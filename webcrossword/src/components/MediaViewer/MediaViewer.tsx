import React, { useState } from 'react';
import { AdditionalHint } from '../../types/crossword';
import './MediaViewer.css';

interface MediaViewerProps {
  additionalHint: AdditionalHint;
  className?: string;
}

export const MediaViewer: React.FC<MediaViewerProps> = ({
  additionalHint,
  className = '',
}) => {
  const [isLoading, setIsLoading] = useState(true);
  const [hasError, setHasError] = useState(false);

  const handleLoad = () => {
    setIsLoading(false);
    setHasError(false);
  };

  const handleError = () => {
    setIsLoading(false);
    setHasError(true);
  };

  const renderContent = () => {
    if (hasError) {
      return (
        <div className="media-error">
          <span className="error-icon">⚠️</span>
          <p>コンテンツを読み込めませんでした</p>
        </div>
      );
    }

    switch (additionalHint.type) {
      case 'text':
        return (
          <div className="text-content">
            <p>{additionalHint.content}</p>
          </div>
        );

      case 'image':
        return (
          <>
            {isLoading && (
              <div className="loading-placeholder">
                <div className="loading-spinner" />
                <p>画像を読み込み中...</p>
              </div>
            )}
            <img
              src={additionalHint.content}
              alt={additionalHint.description || '追加ヒント画像'}
              onLoad={handleLoad}
              onError={handleError}
              style={{ display: isLoading ? 'none' : 'block' }}
            />
          </>
        );

      case 'video':
        return (
          <>
            {isLoading && (
              <div className="loading-placeholder">
                <div className="loading-spinner" />
                <p>動画を読み込み中...</p>
              </div>
            )}
            <video
              src={additionalHint.content}
              controls
              preload="metadata"
              onLoadStart={handleLoad}
              onError={handleError}
              style={{ display: isLoading ? 'none' : 'block' }}
            >
              <p>
                お使いのブラウザは動画の再生に対応していません。
                <a href={additionalHint.content} target="_blank" rel="noopener noreferrer">
                  こちらから直接動画を開いてください。
                </a>
              </p>
            </video>
          </>
        );

      case 'audio':
        return (
          <>
            {isLoading && (
              <div className="loading-placeholder">
                <div className="loading-spinner" />
                <p>音声を読み込み中...</p>
              </div>
            )}
            <audio
              src={additionalHint.content}
              controls
              preload="metadata"
              onLoadStart={handleLoad}
              onError={handleError}
              style={{ display: isLoading ? 'none' : 'block' }}
            >
              <p>
                お使いのブラウザはこの音声の再生に対応していません。
                <a href={additionalHint.content} target="_blank" rel="noopener noreferrer">
                  こちらから直接音声を開いてください。
                </a>
              </p>
            </audio>
          </>
        );
      default:
        return (
          <div className="media-error">
            <p>サポートされていないメディア形式です</p>
          </div>
        );
    }
  };

  return (
    <div className={`media-viewer ${className}`}>
      {renderContent()}
    </div>
  );
};

export default MediaViewer;